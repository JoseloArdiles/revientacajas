// El guardado en el navegador, con la base de datos de verdad (plan 6.5.7). `/dev/partidas` deja el
// almacén en `window.partidas`; el reloj es de mentira para no esperar 30 minutos ni 30 días.
import { readFile } from 'node:fs/promises';
import { expect, test, type Page } from '@playwright/test';
import type { Almacen } from '../../src/lib/partidas/almacen.ts';
import type * as Diario from '../../src/lib/diario/diario.ts';
import type * as Partida from '../../src/lib/partidas/partida.ts';

declare const partidas: { almacen: Almacen } & typeof Partida & typeof Diario;

const MINUTO = 60_000;
const DIA = 24 * 60 * MINUTO;

async function abrir(pagina: Page) {
	await pagina.goto('/dev/partidas');
	await pagina.waitForFunction(() => 'partidas' in window);
}

/** Crea una partida, le pone un alias y la cierra. Devuelve su identificador. */
const crear = (pagina: Page, alias: string) =>
	pagina.evaluate(async (alias) => {
		const abierta = await partidas.nuevaPartida();
		const { perfil } = abierta.motor.vista();
		await abierta.jugar({ tipo: 'CambiarPerfil', perfil: { ...perfil, alias } });
		await abierta.cerrar();
		return abierta.motor.id;
	}, alias);

/** Abre una partida guardada, le cambia el alias y la cierra. */
const renombrar = (pagina: Page, id: string, alias: string) =>
	pagina.evaluate(
		async ([id, alias]) => {
			const abierta = await partidas.abrirPartida(id!);
			const { perfil } = abierta.motor.vista();
			await abierta.jugar({ tipo: 'CambiarPerfil', perfil: { ...perfil, alias: alias! } });
			await abierta.cerrar();
		},
		[id, alias]
	);

const alias = (pagina: Page) =>
	pagina.evaluate(async () =>
		(await partidas.almacen.lista()).map((p) => p.resumen?.perfil.alias ?? p.problema)
	);

test.beforeEach(async ({ page }) => {
	await page.clock.install({ time: new Date(2026, 11, 22, 10) });
	await abrir(page);
});

test('una partida sigue ahí al recargar', async ({ page }) => {
	// Con el reloj parado: «pendiente» solo dura medio segundo.
	await page.clock.pauseAt(new Date(2026, 11, 22, 10, 1));
	await page.getByRole('button', { name: 'Nueva partida' }).click();
	await expect(page.getByTestId('estado')).toHaveText('pendiente');
	await page.clock.runFor(600);
	await expect(page.getByTestId('estado')).toHaveText('guardado');
	await page.clock.resume();
	const id = await page.locator('strong').innerText();

	await page.reload();
	await expect(page.getByRole('listitem')).toContainText(`${id}: Gato`);
	await page.getByRole('button', { name: 'Abrir' }).click();
	await expect(page.locator('strong')).toHaveText(id);
	const activa = await page.evaluate(
		() => JSON.parse(localStorage.getItem('rc.ajustes.v1') ?? '{}').activa
	);
	expect(activa).toBe(id);
});

test('lo pendiente se guarda al dejar la página', async ({ page }) => {
	await page.evaluate(async () => {
		const abierta = await partidas.nuevaPartida();
		await abierta.jugar({ tipo: 'Entrar' });
		dispatchEvent(new Event('pagehide'));
		Object.defineProperty(document, 'visibilityState', { value: 'hidden' });
		document.dispatchEvent(new Event('visibilitychange'));
	});
	// El reloj de mentira no ha avanzado: no ha sido el medio segundo.
	await expect.poll(() => alias(page)).toEqual(['Gato']);
});

test('cada media hora aparta una copia, y se puede volver a ella', async ({ page }) => {
	const id = await crear(page, 'Uno');
	await renombrar(page, id, 'Dos'); // La primera vez aparta «Uno».
	await page.clock.setSystemTime(new Date(2026, 11, 22, 10, 20));
	await renombrar(page, id, 'Tres'); // Aún no.
	const copias = () =>
		page.evaluate(
			async (id) => (await partidas.almacen.copias(id)).map((c) => c.resumen?.perfil.alias),
			id
		);
	expect(await copias()).toEqual(['Uno']);
	await page.clock.setSystemTime(new Date(2026, 11, 22, 10, 31));
	await renombrar(page, id, 'Cuatro');
	expect(await copias()).toEqual(['Tres']);

	await page.evaluate((id) => partidas.almacen.restaurar(id, 1), id);
	expect(await alias(page)).toEqual(['Tres']);
	expect(await copias()).toEqual(['Cuatro']);
});

test('una borrada espera 30 días', async ({ page }) => {
	const id = await crear(page, 'Uno');
	const borradas = () =>
		page.evaluate(async () => (await partidas.almacen.borradas()).map((b) => b.dias));
	await page.evaluate((id) => partidas.almacen.borrar(id), id);
	expect(await alias(page)).toEqual([]);
	expect(await borradas()).toEqual([30]);
	await page.evaluate((id) => partidas.almacen.recuperar(id), id);
	expect(await alias(page)).toEqual(['Uno']);

	await page.evaluate((id) => partidas.almacen.borrar(id), id);
	await page.clock.setSystemTime(new Date(2026, 11, 22, 10).getTime() + 29.5 * DIA);
	expect(await borradas()).toEqual([1]);
	await page.clock.setSystemTime(new Date(2026, 11, 22, 10).getTime() + 30 * DIA + MINUTO);
	expect(await borradas()).toEqual([]);
});

test('no caben más de seis', async ({ page }) => {
	for (const nombre of ['1', '2', '3', '4', '5', '6']) await crear(page, nombre);
	await expect(crear(page, '7')).rejects.toThrow('Ya hay 6 partidas');
	expect(await alias(page)).toHaveLength(6);
});

test('no se abre a la vez en dos pestañas', async ({ page, context }) => {
	const id = await crear(page, 'Uno');
	await page.evaluate(async (id) => {
		Object.assign(window, { mia: await partidas.abrirPartida(id) });
	}, id);
	const otra = await context.newPage();
	await abrir(otra);
	await expect(otra.evaluate((id) => partidas.abrirPartida(id).then(() => 0), id)).rejects.toThrow(
		'ya está abierta en otra pestaña'
	);
	await page.close();
	await expect
		.poll(() => otra.evaluate((id) => partidas.abrirPartida(id).then(() => 'sí', String), id))
		.toBe('sí');
});

test('se exporta a un archivo y se importa en otro navegador', async ({ page, browser }) => {
	const id = await crear(page, 'Viajera');
	await abrir(page);
	const bajada = page.waitForEvent('download');
	await page.getByRole('button', { name: 'Exportar' }).click();
	const archivo = await (await bajada).path();
	expect(await readFile(archivo, 'utf8')).toContain('"tipo":"partida de Revientacajas"');

	const otro = await (await browser.newContext()).newPage();
	await abrir(otro);
	const elegir = async (ruta: string | { name: string; mimeType: string; buffer: Buffer }) => {
		const ventana = otro.waitForEvent('filechooser');
		await otro.getByRole('button', { name: 'Importar' }).click();
		await (await ventana).setFiles(ruta);
	};
	await elegir(archivo);
	await expect(otro.getByRole('listitem')).toContainText('Viajera');
	await expect(otro.getByRole('listitem')).not.toContainText(id); // Entra con otro identificador.
	const nota = { name: 'nota.json', mimeType: 'application/json', buffer: Buffer.from('{}') };
	await elegir(nota);
	await expect(otro.locator('main').getByRole('status')).toHaveText(
		'Este archivo no es una partida de Revientacajas.'
	);
	await otro.context().close();
});

test('al sustituir una partida, la de antes se puede recuperar', async ({ page }) => {
	const una = await crear(page, 'Una');
	const otra = await crear(page, 'Otra');
	const despues = await page.evaluate(
		async ([una, otra]) => {
			const { almacen, sustituir } = partidas;
			const partida = (await almacen.cargar(otra!))!;
			const resumen = (await almacen.lista()).find((p) => p.id === otra)!.resumen!;
			// El archivo es de «Otra», que también está aquí: no se le pasa por encima.
			const nueva = await sustituir(una!, { resumen, partida });
			return { nueva, borradas: (await almacen.borradas()).map((b) => b.id) };
		},
		[una, otra]
	);
	expect([una, otra]).not.toContain(despues.nueva);
	expect(despues.borradas).toEqual([una]);
	expect(await alias(page)).toEqual(['Otra', 'Otra']);
});

test('una partida estropeada sale en la lista y no pisa la copia buena', async ({ page }) => {
	const id = await crear(page, 'Uno');
	await renombrar(page, id, 'Dos');
	await page.evaluate(
		(id) =>
			new Promise<void>((listo) => {
				const abrir = indexedDB.open('revientacajas');
				abrir.onsuccess = () => {
					const cambio = abrir.result.transaction('juego', 'readwrite');
					const cajon = cambio.objectStore('juego');
					const leer = cajon.get(`partidas/${id}`);
					leer.onsuccess = () =>
						cajon.put({ ...leer.result, partida: '{"version":1' }, `partidas/${id}`);
					cambio.oncomplete = () => (abrir.result.close(), listo());
				};
			}),
		id
	);
	expect((await alias(page))[0]).toMatch(/partida/);
	await expect(renombrar(page, id, 'Tres')).rejects.toThrow();
	await page.evaluate((id) => partidas.almacen.restaurar(id, 1), id);
	expect(await alias(page)).toEqual(['Uno']);
});

test('el diario de sesión solo se guarda si se activa, y al apagarlo se borra', async ({ page }) => {
	const jugar = (id: string, activar?: boolean) =>
		page.evaluate(
			async ([id, activar]) => {
				if (activar !== undefined) await partidas.guardarSesiones(id as string, !!activar);
				const abierta = await partidas.abrirPartida(id as string);
				await abierta.jugar({ tipo: 'Entrar' });
				await abierta.cerrar();
				const sesiones = await partidas.sesionesGuardadas(id as string);
				return sesiones.map((s) => s.entradas.map((e) => e.que));
			},
			[id, activar] as const
		);
	const id = await crear(page, 'Paca');
	expect(await jugar(id)).toEqual([]);
	expect(await jugar(id, true)).toEqual([['inicio', 'accion']]);
	await page.reload();
	await page.waitForFunction(() => 'partidas' in window);
	await page.clock.setSystemTime(new Date(2026, 11, 22, 11));
	expect(await jugar(id)).toHaveLength(2);
	expect(await jugar(id, false)).toEqual([]);
});

test('el diario de sesión se exporta con lo que se ha hecho', async ({ page }) => {
	await page.getByRole('button', { name: 'Nueva partida' }).click();
	const descarga = page.waitForEvent('download');
	await page.getByRole('button', { name: 'Exportar diario' }).click();
	const archivo = await descarga;
	expect(archivo.suggestedFilename()).toBe('diario-revientacajas-Gato-2026-12-22.json');
	const { formato, sesiones } = JSON.parse(await readFile(await archivo.path(), 'utf8'));
	expect(formato).toBe(1);
	expect(sesiones[0].datos).toMatchObject({ plataforma: 'web', inicio: { ausencia: 'primera' } });
	expect(sesiones[0].contenido).toMatch(/^[0-9a-f]{12}$/);
	expect(sesiones[0].entradas).toMatchObject([
		{ que: 'inicio' },
		{ que: 'accion', accion: { tipo: 'Entrar' } }
	]);
});

test('sin la bandera no hay datos de uso ni se pide nada a su servidor', async ({ page }) => {
	const pedidas: string[] = [];
	page.on('request', (r) => pedidas.push(new URL(r.url()).pathname));
	const hay = await page.evaluate(async () => {
		const abierta = await partidas.nuevaPartida();
		await abierta.jugar({ tipo: 'Entrar' });
		await abierta.cerrar();
		return abierta.datosDeUso !== undefined;
	});
	expect(hay).toBe(false);
	expect(pedidas.filter((ruta) => ruta.startsWith('/datos/'))).toEqual([]);
});
