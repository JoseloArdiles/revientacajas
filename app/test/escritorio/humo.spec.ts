// Pruebas de humo de la app de escritorio real (spike S9): las tres del plan (arranca, carga una
// partida y compila «hola» en el taller), lo que se guarda en el disco y las de los enlaces externos
// (6.10.3).
//
// Cómo compilar y lanzar: mira `playwright.escritorio.config.ts`.

import { readFileSync } from 'node:fs';
import type { Page } from '@playwright/test';
import { initSync, Motor, type Accion } from '../../src/lib/nucleo/generado/nucleo.js';
import { minutosAhora } from '../../src/lib/nucleo/reloj.ts';
import type { Borrada, EnLista } from '../../src/lib/partidas/almacen.ts';
import { expect, invocar, ORIGEN, pedir, powershell, test } from './app.ts';

const LIBRO = 'https://book.rustlang-es.org/';

/** El botón de la portada sin partidas. Sale sin esperar al núcleo. */
const empezar = (pagina: Page) => pagina.getByRole('link', { name: 'Empezar el golpe' });

/** Espera a la marca que pone la portada cuando el núcleo está listo. */
const nucleoListo = (pagina: Page) =>
	expect.poll(() => pagina.evaluate(() => performance.getEntriesByName('nucleo-listo').length)).toBe(1);

test('arranca: la ventana carga, el núcleo está listo y se puede empezar', async ({ app }) => {
	const { pagina } = app;
	await expect(empezar(pagina)).toBeVisible({ timeout: 30_000 });
	await nucleoListo(pagina);
	// Y el aviso que llega al backend por IPC (`nucleo_listo`), con lo que tardó.
	await expect.poll(app.salida).toMatch(/nucleo_listo: núcleo .* a los \d+ ms/);
	console.log(app.salida().match(/nucleo_listo: .*/)?.[0]);
});

test('empieza una partida, y al volver a abrir la app se puede seguir', async ({ app }) => {
	await empezar(app.pagina).click({ timeout: 30_000 });
	await app.pagina.getByLabel('¿Cómo te llaman').fill('Reme');
	await app.pagina.getByRole('button', { name: 'Subir al tren' }).click();
	// Lo que haya después depende de si el prólogo va en esta versión: con el contenido publicado, la escena.
	await expect(app.pagina).toHaveURL(/\/distrito\/0/);
	const alias = async () =>
		(await pedir<EnLista[]>(app.pagina, 'lista_de_partidas')).map((p) => p.resumen?.perfil.alias);
	await expect.poll(alias).toEqual(['Reme']);

	await app.reabrir();
	await expect(app.pagina.getByRole('link', { name: 'Seguir el golpe' })).toBeVisible({
		timeout: 30_000
	});
	// El taller solo se ofrece aquí: la portada sabe que está en el escritorio (`__TAURI_INTERNALS__`).
	await expect(app.pagina.getByRole('link', { name: 'Taller' })).toBeVisible();
});

test('abre el taller y compila «hola» con el rustc del equipo', async ({ app }) => {
	const { pagina } = app;
	await expect(empezar(pagina)).toBeVisible({ timeout: 30_000 });
	await pagina.evaluate(() => location.assign('/taller'));
	await expect(pagina.getByRole('heading', { name: 'El taller' })).toBeVisible();
	// La ruta cambia dentro de la app (SvelteKit), sin salir del origen.
	expect(new URL(pagina.url()).origin).toBe(ORIGEN);

	// El taller encuentra rustc 1.100.0 con wasm32-wasip1 (`estado_taller`).
	const codigo = pagina.getByRole('textbox', { name: 'Tu código' });
	await expect(codigo).toBeVisible({ timeout: 30_000 });
	await codigo.fill('fn main() {\n    let quien = "Reme";\n    println!("¡Hola, {quien}!");\n}\n');
	await pagina.getByRole('button', { name: 'Compilar y ejecutar' }).click();

	// rustc compila a wasm32-wasip1 y wasmtime lo ejecuta: sale lo que escribe el programa.
	await expect(pagina.getByText('Tu programa terminó sin errores.')).toBeVisible({ timeout: 60_000 });
	await expect(pagina.getByText('¡Hola, Reme!', { exact: true })).toBeVisible();

	// Y si no compila, lo cuenta el Escribano, con el mensaje de rustc.
	await codigo.fill('fn main() {\n    let monedas: u32 = "tres";\n}\n');
	await pagina.getByRole('button', { name: 'Compilar y ejecutar' }).click();
	await expect(pagina.getByText('Tu programa no compila: 1 error.')).toBeVisible({ timeout: 60_000 });
	await expect(pagina.getByText('Artículo E0308', { exact: true })).toBeVisible();
});

test('una caja escrita entera pasa sus pruebas, y con la plantilla no', async ({ app }) => {
	await expect(empezar(app.pagina)).toBeVisible({ timeout: 30_000 });
	type Reto = { archivos: { ruta: string; codigo: string }[]; ocultas: number };
	type Informe = {
		superado: boolean;
		solucion: { ruta: string; codigo: string }[];
		pruebas: { resultado: { tipo: string } }[];
	};
	const { archivos, ocultas } = await pedir<Reto>(app.pagina, 'reto_del_taller', { reto: 'J03' });
	expect(ocultas).toBeGreaterThan(0);
	// El canal por el que cuenta cómo va: aquí no lo escucha nadie.
	const avance = '__CHANNEL__:1';
	const probar = (archivos: Reto['archivos']) =>
		pedir<Informe>(app.pagina, 'probar_reto', { reto: 'J03', archivos, avance });
	const sinHacer = await probar(archivos);
	expect(sinHacer).toMatchObject({ superado: false, solucion: [] });

	const codigo = [
		'fn parte_de_cada_uno(botin: u32, ladrones: u32) -> u32 {\n    botin / ladrones\n}\n',
		'fn lo_que_sobra(botin: u32, ladrones: u32) -> u32 {\n    botin % ladrones\n}\n',
		'fn bonus(intentos: u32) -> u32 {\n    intentos * 10\n}\n'
	].join('\n');
	const hecho = await probar([{ ruta: archivos[0]!.ruta, codigo }]);
	expect(hecho.superado).toBe(true);
	expect(hecho.solucion[0]?.codigo).not.toBe(archivos[0]!.codigo);
	expect(hecho.pruebas.length).toBeGreaterThan(ocultas);
});

test('una partida sigue donde estaba aunque la app se corte de golpe, y se puede borrar y recuperar', async ({
	app
}) => {
	// Se juega aquí, con el mismo núcleo que lleva la app, y con un índice que solo tiene la taquilla: así no
	// depende de qué distritos estén publicados.
	const wasm = new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url);
	initSync({ module: readFileSync(wasm) });
	const caja = '00-estacion-del-norte/taquilla';
	const indice = JSON.stringify({
		version: 1,
		distritos: [
			{ id: '00-estacion-del-norte', parada: 0, nombre: 'Estación del Norte', publicado: true }
		],
		cajas: [{ id: caja, parada: 0, nombre: 'La taquilla de la estación', clase: 'Taquilla' }]
	});
	const motor = new Motor(indice, undefined, 7n);
	const { id } = motor;
	// Hoy, que es el día que apunta la portada en cuanto la abre.
	const ahora = minutosAhora();
	const guardar = async (accion: Accion) => {
		motor.despachar(accion, ahora);
		await pedir(app.pagina, 'guardar_partida', { id, partida: motor.exportar() });
	};
	const alias = async () =>
		(await pedir<EnLista[]>(app.pagina, 'lista_de_partidas')).map(
			(p) => p.resumen?.perfil.alias ?? p.problema
		);

	expect(await alias()).toEqual([]);
	await guardar({ tipo: 'CambiarPerfil', perfil: { ...motor.vista().perfil, alias: 'Reme' } });
	await guardar({ tipo: 'EmpezarCaja', parada: 0, caja });
	await guardar({ tipo: 'ProbarCombinacion', caja, combinacion: '1 2 3' });

	await app.reabrir();
	expect(await alias()).toEqual(['Reme']);
	const guardada = await pedir<string>(app.pagina, 'cargar_partida', { id });
	const recuperado = new Motor(indice, guardada, 0n);
	expect(recuperado.vista().en_juego?.cerradura).toMatchObject({ quedan: 5 });
	expect(recuperado.vista()).toEqual(motor.vista());

	await pedir(app.pagina, 'borrar_partida', { id });
	expect(await alias()).toEqual([]);
	expect(await pedir<Borrada[]>(app.pagina, 'partidas_borradas')).toMatchObject([{ id, dias: 30 }]);
	await pedir(app.pagina, 'recuperar_partida', { id });
	expect(await alias()).toEqual(['Reme']);
});

test('una etapa del juego de terminal se cambia, se guarda y pasa sus pruebas', async ({ app }) => {
	await expect(empezar(app.pagina)).toBeVisible({ timeout: 30_000 });
	const etapas = await pedir<{ id: string; con_pruebas: boolean }[]>(app.pagina, 'etapas_del_taller');
	const etapa = etapas.find((e) => e.con_pruebas)!.id;
	const codigo = `// A medias.\n${await pedir<string>(app.pagina, 'copia_de_etapa', { etapa })}`;
	const archivos = [{ ruta: 'src/main.rs', codigo }];
	await pedir(app.pagina, 'guardar_trabajo', { trabajo: etapa, archivos });

	await app.reabrir();
	await expect(empezar(app.pagina)).toBeVisible({ timeout: 30_000 });
	expect(await pedir(app.pagina, 'leer_trabajo', { trabajo: etapa })).toEqual(archivos);

	type Informe = { propias: { resultado: { tipo: string } }[]; informe: object };
	const { propias, informe } = await pedir<Informe>(app.pagina, 'probar_etapa', { etapa, codigo });
	expect(informe).toMatchObject({ compila: true, error: null, rechazo: null });
	expect(propias.length).toBeGreaterThan(0);
	expect(propias.map((p) => p.resultado.tipo)).toEqual(propias.map(() => 'Pasa'));
});

/**
 * Responde por el backend a las llamadas a `open_url`, sin abrir nada, y las apunta: devuelve cómo leerlas.
 *
 * La IPC de Tauri en Windows es un `fetch` a `http://ipc.localhost/<comando>`, y se cambia ese `fetch` dentro de la página.
 * Con `page.route` no vale: en la CI, una de cada tantas veces que se abre la app, Playwright deja de ver sus peticiones en
 * cuanto empieza a interceptarlas, aunque se recargue, y la llamada llega al backend.
 */
async function interceptarOpener(pagina: Page): Promise<() => Promise<string[]>> {
	await pagina.evaluate(() => {
		const pedidasAOpener: string[] = [];
		const deVerdad = window.fetch;
		window.fetch = (que, opciones) => {
			const url = new URL(que instanceof Request ? que.url : que, location.href);
			const esAbrir = decodeURIComponent(url.pathname) === '/plugin:opener|open_url';
			if (url.hostname !== 'ipc.localhost' || !esAbrir) return deVerdad(que, opciones);
			pedidasAOpener.push((JSON.parse(String(opciones?.body)) as { url: string }).url);
			const headers = { 'Content-Type': 'application/json', 'Tauri-Response': 'ok' };
			return Promise.resolve(new Response('null', { headers }));
		};
		Object.assign(window, { pedidasAOpener });
	});
	const pedidas = () => pagina.evaluate(() => Reflect.get(window, 'pedidasAOpener') as string[]);
	// Comprobación de seguridad antes de pulsar el enlace de verdad: si la llamada se escapara, llegaría al backend, que la
	// rechaza (no está en la capacidad), y la prueba pararía aquí sin abrir ningún navegador.
	const sonda = 'https://example.com/sonda';
	expect(await invocar(pagina, 'plugin:opener|open_url', { url: sonda })).toBe('bien');
	expect(await pedidas()).toEqual([sonda]);
	return async () => (await pedidas()).slice(1);
}

test('el enlace del Libro se pide a opener y la ventana del juego no cambia de dirección', async ({
	app
}) => {
	const { pagina } = app;
	await expect(empezar(pagina)).toBeVisible({ timeout: 30_000 });
	const pedidas = await interceptarOpener(pagina);
	const antes = pagina.url();

	await pagina.getByRole('link', { name: 'El Libro' }).click();
	await expect.poll(pedidas).toEqual([LIBRO]);

	// Un rato después, la ventana sigue en la portada.
	await pagina.waitForTimeout(1_000);
	expect(pagina.url()).toBe(antes);
	await expect(empezar(pagina)).toBeVisible();
});

test('on_navigation: la ventana no sale del origen de la app aunque se salte la interfaz', async ({
	app
}) => {
	const { pagina } = app;
	await expect(empezar(pagina)).toBeVisible({ timeout: 30_000 });
	// Intentar irse corta lo que se esté descargando, aunque luego no se vaya a ningún sitio.
	await nucleoListo(pagina);
	const antes = pagina.url();
	const paginasAntes = pagina.context().pages().length;

	// Sin pasar por el clic que intercepta la interfaz: navegación directa y ventana nueva.
	await pagina.evaluate(() => {
		window.location.href = 'https://example.com/';
	});
	await pagina.evaluate(() => {
		window.open('https://example.com/otra', '_blank');
	});
	await pagina.waitForTimeout(1_500);

	expect(pagina.url()).toBe(antes);
	expect(pagina.context().pages().length).toBe(paginasAntes);
	await expect(empezar(pagina)).toBeVisible();
	await expect.poll(app.salida).toContain('navegación bloqueada: https://example.com/');
	await expect.poll(app.salida).toContain('ventana nueva bloqueada: https://example.com/otra');
});

test('el permiso de opener solo deja abrir las direcciones de 6.10.3', async ({ app }) => {
	const { pagina } = app;
	await expect(empezar(pagina)).toBeVisible({ timeout: 30_000 });
	// Ninguna de estas debe abrirse: el backend las rechaza antes de llamar al sistema.
	for (const [url, con] of [
		['https://example.com/', undefined],
		['http://book.rustlang-es.org/', undefined],
		['https://book.rustlang-es.org.malo.com/', undefined],
		['https://github.com/otra-persona/otro-repo', undefined],
		['https://github.com/JoseloArdiles/revientacajas-falso/', undefined],
		['file:///C:/Windows/win.ini', undefined],
		['ms-settings:privacy', undefined],
		// Una dirección permitida, pero con otro programa: tampoco.
		[LIBRO, 'C:\\Windows\\System32\\notepad.exe']
	] as const) {
		const resultado = await invocar(pagina, 'plugin:opener|open_url', { url, with: con });
		expect(resultado, url).toContain('Not allowed to open url');
	}
	// Y el resto de opener (rutas y carpetas) ni siquiera está en la capacidad.
	expect(await invocar(pagina, 'plugin:opener|open_path', { path: 'C:\\Windows' })).toMatch(
		/not allowed/i
	);
});

// ---------------------------------------------------------------------------------------------
// Efectos en el sistema: abren el navegador de verdad y lanzan un aviso de Windows. Solo con
// REVIENTACAJAS_EFECTOS_DEL_SISTEMA=1: la CI las pasa una vez; en tu equipo, con --repeat-each,
// abrirían una pestaña y un aviso en cada pasada.
// ---------------------------------------------------------------------------------------------

test.describe('efectos en el sistema', () => {
	test.skip(
		!process.env.REVIENTACAJAS_EFECTOS_DEL_SISTEMA,
		'solo con REVIENTACAJAS_EFECTOS_DEL_SISTEMA=1'
	);

	test('el navegador del sistema abre el Libro', async ({ app }) => {
		const { pagina } = app;
		await expect(empezar(pagina)).toBeVisible({ timeout: 30_000 });
		const antes = pagina.url();

		// Sin interceptar: si el permiso o Windows (ShellExecute) fallan, la llamada se rechaza.
		expect(await invocar(pagina, 'plugin:opener|open_url', { url: LIBRO })).toBe('bien');
		await pagina.waitForTimeout(2_000);
		expect(pagina.url()).toBe(antes);

		// Qué programa lo abrió (si aún vive): queda anotado en el informe de la prueba.
		const procesos = powershell(
			"Get-CimInstance Win32_Process | Where-Object { $_.ProcessId -ne $PID -and $_.CommandLine -like '*book.rustlang-es.org*' } | ForEach-Object { $_.Name }"
		);
		const navegador = procesos || 'ninguno con la dirección a la vista (ya se la pasó a otro proceso)';
		test.info().annotations.push({ type: 'navegador', description: navegador });
		console.log(`Proceso que abrió el Libro: ${navegador}`);
	});

	test('U17: el aviso de prueba llega a Windows', async ({ app }) => {
		const { pagina } = app;
		await expect(empezar(pagina)).toBeVisible({ timeout: 30_000 });
		const resultado = await invocar(pagina, 'probar_recordatorio', {});
		test.skip(/not found/i.test(resultado), 'compilada sin la feature recordatorio');
		expect(resultado).toBe('bien');

		// Desde target\release el plugin no pone el AUMID de la app (solo lo hace instalada con
		// NSIS), y Windows lo enseña como un aviso de PowerShell. Se anota lo que quedó en el
		// centro de notificaciones.
		await pagina.waitForTimeout(2_000);
		const avisos = powershell(
			"[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType=WindowsRuntime] | Out-Null; " +
				"[Windows.UI.Notifications.ToastNotificationManager]::History.GetHistory('{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\\WindowsPowerShell\\v1.0\\powershell.exe') | " +
				"ForEach-Object { $_.Content.GetXml() } | Select-String 'llaves que piden repaso' | Measure-Object | ForEach-Object { $_.Count }"
		);
		test.info().annotations.push({ type: 'avisos en el centro de notificaciones', description: avisos });
		console.log(`Avisos de la app en el centro de notificaciones: ${avisos}`);
	});
});
