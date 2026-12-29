// La ventana se abre donde se cerró (plan 6.3.1, `escritorio/src/ventana.rs`).

import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { conLaVentana, expect, pedir, test, type App } from './app.ts';

/** Dónde está la ventana, cuánto mide por dentro y si llena la pantalla, según la propia app. */
const comoEsta = async ({ pagina }: App) => ({
	sitio: await pedir<{ x: number; y: number }>(pagina, 'plugin:window|outer_position'),
	medida: await pedir<{ width: number; height: number }>(pagina, 'plugin:window|inner_size'),
	maximizada: await pedir<boolean>(pagina, 'plugin:window|is_maximized')
});

// Se mueve desde fuera, como quien usa el ratón: la interfaz no tiene permiso para hacerlo.
const mover = (app: App) =>
	conLaVentana(app.proceso, '[W.U]::MoveWindow($v, 60, 40, 900, 680, $true)');
const maximizar = (app: App) => conLaVentana(app.proceso, '[W.U]::ShowWindow($v, 3)');
const restaurar = (app: App) => conLaVentana(app.proceso, '[W.U]::ShowWindow($v, 9)');
const minimizar = (app: App) => conLaVentana(app.proceso, '[W.U]::ShowWindow($v, 6)');

/** Que la ventana la cierre la interfaz, un poco después, como hace `antesDeCerrar` (`plataforma.ts`). */
const cerrarDesdeLaInterfaz = ({ pagina }: App) =>
	pagina.evaluate(async () => {
		type Internas = {
			invoke: (comando: string, argumentos: object) => Promise<unknown>;
			transformCallback: (llamada: () => void) => number;
		};
		const tauri = (window as unknown as { __TAURI_INTERNALS__: Internas }).__TAURI_INTERNALS__;
		const destruir = () => void tauri.invoke('plugin:window|destroy', { label: 'main' });
		await tauri.invoke('plugin:event|listen', {
			event: 'tauri://close-requested',
			target: { kind: 'Window', label: 'main' },
			handler: tauri.transformCallback(() => setTimeout(destruir, 300))
		});
	});

const archivo = (app: App) => path.join(app.carpeta, 'del-equipo', 'ventana.json');

test('la ventana se abre donde se cerró y con el mismo tamaño', async ({ app }) => {
	const alAbrir = await comoEsta(app);
	mover(app);
	const movida = await comoEsta(app);
	expect(movida.sitio).not.toEqual(alAbrir.sitio);
	expect(movida.medida).not.toEqual(alAbrir.medida);

	await app.cerrarConLaX();
	await app.reabrir();
	expect(await comoEsta(app)).toEqual(movida);

	// Con una partida abierta se cierra de otra manera: la interfaz para el cierre, guarda y destruye ella
	// la ventana.
	await cerrarDesdeLaInterfaz(app);
	conLaVentana(app.proceso, '[W.U]::MoveWindow($v, 90, 70, 880, 660, $true)');
	const otraVez = await comoEsta(app);
	expect(otraVez).not.toEqual(movida);
	await app.cerrarConLaX();
	await app.reabrir();
	expect(await comoEsta(app)).toEqual(otraVez);

	// Cerrada desde la barra de tareas, minimizada: vuelve a la vista.
	minimizar(app);
	await app.cerrarConLaX();
	await app.reabrir();
	expect(await comoEsta(app)).toEqual(otraVez);
});

test('maximizada sigue maximizada, y al restaurarla vuelve a su sitio', async ({ app }) => {
	mover(app);
	const movida = await comoEsta(app);
	maximizar(app);
	// Dos veces: la segunda, sin haberla tocado, tampoco pierde el sitio de antes de maximizar.
	for (let vez = 0; vez < 2; vez++) {
		await app.cerrarConLaX();
		await app.reabrir();
		expect((await comoEsta(app)).maximizada).toBe(true);
	}
	restaurar(app);
	expect(await comoEsta(app)).toEqual(movida);
});

test('con el archivo roto o de otra pantalla, la app se abre a la vista', async ({ app }) => {
	const deSiempre = await comoEsta(app);
	await app.cerrarConLaX();
	const { main } = JSON.parse(readFileSync(archivo(app), 'utf8'));

	// A medio escribir: como si no hubiera archivo.
	writeFileSync(archivo(app), '{ "main": { "width": 90');
	await app.reabrir();
	expect((await comoEsta(app)).medida).toEqual(deSiempre.medida);
	await app.cerrarConLaX();

	// En un monitor de la izquierda que ya no está, y otro de arriba del que solo asoma el borde de abajo.
	for (const lejos of [
		{ x: -30_000, y: 0 },
		{ x: 60, y: 20 - main.height }
	]) {
		// Y demasiado estrecha, de paso.
		writeFileSync(archivo(app), JSON.stringify({ main: { ...main, ...lejos, width: 10 } }));
		await app.reabrir();
		const { sitio, medida } = await comoEsta(app);
		const escala = await pedir<number>(app.pagina, 'plugin:window|scale_factor');
		expect(medida.width).toBeGreaterThanOrEqual(800 * escala);
		expect(medida.height).toBeGreaterThanOrEqual(600 * escala);
		const pantallas = await pedir<Pantalla[]>(app.pagina, 'plugin:window|available_monitors');
		expect(pantallas.some((p) => dentro(sitio, p))).toBe(true);
		expect(conLaVentana(app.proceso, '[W.U]::IsWindowVisible($v)')).toBe('True');
		await app.cerrarConLaX();
	}
});

test('si es más grande que la pantalla, se abre más pequeña y con la barra de título a la vista', async ({ app }) => {
	await app.cerrarConLaX();
	const { main } = JSON.parse(readFileSync(archivo(app), 'utf8'));
	writeFileSync(archivo(app), JSON.stringify({ main: { ...main, x: 0, y: 0, width: 9000, height: 7000 } }));
	await app.reabrir();
	const { sitio, maximizada } = await comoEsta(app);
	const porFuera = await pedir<{ width: number; height: number }>(app.pagina, 'plugin:window|outer_size');
	const pantallas = await pedir<Pantalla[]>(app.pagina, 'plugin:window|available_monitors');
	const suya = pantallas.find((p) => dentro(sitio, p));
	expect(maximizada).toBe(false);
	expect(suya, `la esquina, en ${JSON.stringify(sitio)}`).toBeDefined();
	expect(sitio.x + porFuera.width).toBeLessThanOrEqual(suya!.position.x + suya!.size.width);
	expect(sitio.y + porFuera.height).toBeLessThanOrEqual(suya!.position.y + suya!.size.height);
});

test('Ctrl y + agrandan la ventana entera, y con Ctrl y 0 vuelve a su tamaño', async ({ app }) => {
	const ancho = () => app.pagina.evaluate(() => innerWidth);
	const deSiempre = await ancho();
	await app.pagina.keyboard.press('Control++');
	await app.pagina.keyboard.press('Control++');
	// Con el zoom al 125 % caben menos píxeles de la página en la misma ventana.
	await expect.poll(ancho).toBeLessThan(deSiempre * 0.85);
	await app.pagina.keyboard.press('Control+0');
	await expect.poll(ancho).toBe(deSiempre);
});

type Pantalla = {
	position: { x: number; y: number };
	size: { width: number; height: number };
};

const dentro = ({ x, y }: { x: number; y: number }, { position, size }: Pantalla) =>
	x >= position.x && x < position.x + size.width && y >= position.y && y < position.y + size.height;
