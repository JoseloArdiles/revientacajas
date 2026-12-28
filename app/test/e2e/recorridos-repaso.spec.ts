// E2E-16 (plan 7.6.4): el repaso a lo largo de los días. Las llaves vuelven a los 1, 3 y 7 días de acertarlas, y no jugar
// las oxida, pero nunca les quita un diente.
//
// `page.clock` deja quietas las transiciones de Svelte (plan 7.6.5): aquí solo se adelanta la fecha, y el tiempo corre.
import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { archivo_de_partida, importar_partida } from '../../src/lib/nucleo/generado/nucleo.js';
import { minutosAhora } from '../../src/lib/nucleo/reloj.ts';
import type { Almacen } from '../../src/lib/partidas/almacen.ts';
import { sinMarcas } from '../../src/lib/textos.ts';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { descansar, entrarCon, sinExcepciones } from './recorrido.ts';

declare const partidas: { almacen: Almacen };

/** Un lunes por la mañana. El día de juego empieza a las 4:00. */
const elDia = (dias: number, hora = 10, minuto = 0) => new Date(2027, 1, 1 + dias, hora, minuto);
/** Cuántos días de juego hay desde la época hasta ese lunes. */
const LUNES = Math.floor((minutosAhora(elDia(0)) - 4 * 60) / (24 * 60));

/** A los cuántos días vuelve una llave en cada caja de Leitner (`INTERVALOS`, en `nucleo/src/dominio.rs`). */
const VUELVE_A_LOS = [0, 1, 3, 7, 16, 35];

const contenido = new URL('../../static/contenido/', import.meta.url);
const leer = <T>(ruta: string) => JSON.parse(readFileSync(new URL(ruta, contenido), 'utf8')) as T;
interface Indice {
	conceptos: { id: string; nombre: string }[];
	distritos: { archivos?: { ruta: string }[] }[];
}
interface Distrito {
	retos: { id: string; porque?: { valor: string; correcta?: boolean }[] }[];
}

const limpio = (texto: string) => sinMarcas(texto).replace(/\s+/g, ' ').trim();
const nombreDe = (llave: string) =>
	limpio(leer<Indice>('indice.json').conceptos.find((c) => c.id === llave)?.nombre ?? '');

/** La razón buena de un reto, para cuando el Escribano pide el porqué: con otra, el acierto no cuenta como limpio. */
function razonDe(reto: string): string {
	const archivos = leer<Indice>('indice.json').distritos.flatMap((d) => d.archivos ?? []);
	for (const { ruta } of archivos) {
		const suyo = leer<Distrito>(ruta).retos.find((r) => r.id === reto);
		if (suyo) return limpio(suyo.porque?.find((r) => r.correcta)?.valor ?? '');
	}
	throw new Error(`No encuentro el reto ${reto}`);
}

/**
 * La fecha de la página, desde la próxima que se abra. Los guiones de antes no se quitan y no
 * se sabe en qué orden van: manda el último que se puso.
 */
let puestos = 0;
async function ponerReloj(page: Page, fecha: Date) {
	await page.addInitScript(
		([orden, salto]) => {
			const suya = window as unknown as { reloj?: { orden: number; DeVerdad: DateConstructor } };
			const { orden: anterior, DeVerdad } = suya.reloj ?? { orden: -1, DeVerdad: Date };
			if (anterior > orden!) return;
			suya.reloj = { orden: orden!, DeVerdad };
			window.Date = class extends DeVerdad {
				constructor(...partes: unknown[]) {
					if (partes.length === 0) super(DeVerdad.now() + salto!);
					else super(...(partes as [number]));
				}
				static override now() {
					return DeVerdad.now() + salto!;
				}
			} as DateConstructor;
		},
		[puestos++, fecha.getTime() - Date.now()]
	);
}

/** Las dos primeras paradas, jugadas ese lunes, con esas llaves en esas cajas de Leitner. */
function partidaCon(cajas: Record<string, number>): string {
	const haceDias = (minutosAhora() - minutosAhora(elDia(0))) / (24 * 60);
	let { partida } = importar_partida(partidaEnLaParada(2, 'Rosa', { haceDias }), null);
	for (const [llave, caja] of Object.entries(cajas)) {
		const suya = new RegExp(`("${llave.replace('.', '\\.')}":\\{"caja":)\\d+(,"proximo_repaso":)\\d+`);
		if (!suya.test(partida)) throw new Error(`En la partida no está la llave ${llave}`);
		partida = partida.replace(
			suya,
			(_, antes: string, medio: string) => `${antes}${caja}${medio}${LUNES + VUELVE_A_LOS[caja]!}`
		);
	}
	return archivo_de_partida(partida);
}

/** En qué caja de Leitner está cada llave, en lo que se ha guardado. */
async function cajasGuardadas(page: Page): Promise<Record<string, number>> {
	await descansar(page);
	await page.goto('/dev/partidas');
	await page.waitForFunction(() => 'partidas' in window);
	const guardada = await page.evaluate(async () => {
		const [una] = await partidas.almacen.lista();
		return una ? partidas.almacen.cargar(una.id) : null;
	});
	const { conceptos } = JSON.parse(guardada ?? '{}') as { conceptos: Record<string, { caja: number }> };
	return Object.fromEntries(Object.entries(conceptos).map(([llave, { caja }]) => [llave, caja]));
}

const detalle = (page: Page, llave: string) => page.getByRole('region', { name: nombreDe(llave), exact: true });

/** Repasa una llave sin fallar ni dudar, y se queda en el resumen. */
async function repasarla(page: Page, llave: string) {
	const jugador = new Jugador(page, 0, 1, 2);
	await page.goto(`/repaso?llave=${llave}`);
	const reto = await jugador.contestar(true);
	const porque = page.getByRole('heading', { name: 'Dígame por qué' });
	const resultado = page.locator('#titulo-resultado');
	await expect(porque.or(resultado)).toBeVisible();
	if (await porque.isVisible()) {
		const razones = page.locator('.razones button');
		const cual = (await razones.allInnerTexts()).findIndex((r) => limpio(r) === razonDe(reto));
		expect(cual, `la razón buena de ${reto}`).toBeGreaterThanOrEqual(0);
		await razones.nth(cual).click();
	}
	await expect(resultado).toHaveText(/^La rueda encaja/);
	await jugador.boton('Ver el resumen').click();
	await expect(page.getByRole('link', { name: 'Ver el llavero' })).toBeVisible();
}

test.beforeEach(async ({ page, browserName }) => {
	test.slow(browserName === 'firefox', 'El llavero va fluido, pero Playwright tarda en buscar por nombre entre tantas llaves');
	await page.emulateMedia({ reducedMotion: 'reduce' });
	sinExcepciones(page);
});

test('una llave vuelve al día siguiente, a los 3 días y a los 7, y ni un minuto antes', async ({ page }) => {
	const llave = 'C00.3';
	const suya = detalle(page, llave);
	const repasar = suya.getByRole('link', { name: 'Repasar esta llave' });
	await ponerReloj(page, elDia(0));
	await entrarCon(page, partidaCon({ [llave]: 1 }), `/llavero?llave=${llave}`);
	await expect(suya).toContainText('Repaso mañana');

	const veces = [
		{ dia: 1, dientes: 'Tallada: 1 de 3 dientes', vuelve: 'Vuelve el viernes, con otro código.' },
		{ dia: 1 + 3, dientes: 'Tallada: 2 de 3 dientes', vuelve: 'Vuelve dentro de 7 días, con otro código.' },
		{ dia: 1 + 3 + 7, dientes: 'Tallada: 3 de 3 dientes', vuelve: 'Vuelve dentro de 16 días, con otro código.' }
	];
	for (const { dia, dientes, vuelve } of veces) {
		// Hasta las 4:00 sigue siendo la noche de antes.
		await ponerReloj(page, elDia(dia, 3, 50));
		await page.goto(`/llavero?llave=${llave}`);
		await expect(suya).toContainText(dientes);
		await expect(suya).toContainText('Repaso mañana');
		await expect(repasar).toHaveCount(0);

		await ponerReloj(page, elDia(dia, 4, 10));
		await page.goto(`/llavero?llave=${llave}`);
		await expect(suya).toContainText('Toca hoy');
		await expect(repasar).toBeVisible();
		await repasarla(page, llave);
		const enElResumen = page.getByRole('listitem').filter({ hasText: nombreDe(llave) });
		await expect(enElResumen).toContainText(vuelve);
		await descansar(page);
	}
});

test('sin jugar en semanas o en más de un año, ninguna llave pierde lo que tenía', async ({ page }) => {
	const cajas = { 'C00.1': 1, 'C00.2': 2, 'C00.3': 3, 'C00.4': 4, 'C00.5': 5 };
	const enElLlavero = (llave: string) =>
		page.getByRole('button', { name: new RegExp(`^${nombreDe(llave).replace(/[^\p{L} ]/gu, '.')}: `, 'u') });
	await ponerReloj(page, elDia(0));
	await entrarCon(page, partidaCon(cajas), '/llavero');
	await expect(enElLlavero('C00.1')).toHaveAccessibleName(/: tallada, 1 de 3 dientes$/);
	const alEmpezar = await cajasGuardadas(page);
	expect(alEmpezar).toMatchObject(cajas);

	// Se entra, se mira y se sale. El óxido dice que toca repasar; los dientes siguen siendo los mismos.
	for (const [dias, oxido] of [
		[30, ['muy oxidada', 'muy oxidada', 'muy oxidada', 'empieza a oxidarse', '']],
		[400, ['muy oxidada', 'muy oxidada', 'muy oxidada', 'muy oxidada', 'muy oxidada']]
	] as const) {
		await ponerReloj(page, elDia(dias));
		await page.goto('/plano');
		await expect(page.getByRole('heading', { level: 1, name: 'Plano de Herrumbre' })).toBeVisible();
		await page.goto('/llavero');
		for (const [i, llave] of Object.keys(cajas).entries()) {
			const dientes = Math.min(i + 1, 3);
			await expect(enElLlavero(llave)).toHaveAccessibleName(
				new RegExp(`${dientes} de 3 dientes${oxido[i] && `, ${oxido[i]}`}$`)
			);
		}
		expect(await cajasGuardadas(page), `a los ${dias} días`).toEqual(alEmpezar);
	}

	// Y no se empieza de cero: el primer repaso la sube desde donde estaba.
	await repasarla(page, 'C00.3');
	const alVolver = await cajasGuardadas(page);
	expect(alVolver['C00.3']).toBe(4);
	for (const [llave, caja] of Object.entries(alEmpezar)) {
		expect(alVolver[llave], llave).toBeGreaterThanOrEqual(caja);
	}
});
