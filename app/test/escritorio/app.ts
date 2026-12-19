// El accesorio («fixture») `app`: arranca la app de escritorio real y conecta Playwright con su
// ventana por el protocolo de DevTools (CDP) de WebView2 (spike S9).
//
// ¿Por qué CDP y no `tauri-driver`? `tauri-driver` habla WebDriver y en Windows necesita
// `msedgedriver.exe` de la MISMA versión que el WebView2 instalado, que se actualiza solo: en la
// CI se rompería cada pocas semanas. CDP viene dentro de WebView2 (es Chromium), Playwright ya está
// en el proyecto y el S4 ya lo usó así (`scripts/probar-webview2.mjs`).
//
// Cada prueba arranca su propia app y la cierra al acabar: así «arranca» es un arranque de verdad
// y ninguna prueba hereda lo que dejó la anterior.

import { type ChildProcess, execFileSync, spawn } from 'node:child_process';
import { existsSync } from 'node:fs';
import { createServer, type AddressInfo } from 'node:net';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { test as base, chromium, type Browser, type Page } from '@playwright/test';

/** La raíz del repositorio. */
export const RAIZ = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');

/** El ejecutable compilado con `--features depuracion-remota` (o el que diga la variable). */
export const EJECUTABLE =
	process.env.REVIENTACAJAS_EXE ?? path.join(RAIZ, 'target', 'release', 'escritorio.exe');

/** El origen desde el que WebView2 sirve la app empotrada en el ejecutable (Windows). */
export const ORIGEN = 'http://tauri.localhost';

export type App = {
	pagina: Page;
	navegador: Browser;
	/** Lo que la app ha escrito hasta ahora por su salida estándar y de errores. */
	salida: () => string;
};

/** Un puerto TCP libre de este equipo: se lo pide al sistema y lo suelta. */
async function puertoLibre(): Promise<number> {
	return new Promise((resolver, fallar) => {
		const servidor = createServer();
		servidor.on('error', fallar);
		servidor.listen(0, '127.0.0.1', () => {
			const { port } = servidor.address() as AddressInfo;
			servidor.close(() => resolver(port));
		});
	});
}

const esperar = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** Cierra la app y todo lo que cuelga de ella (los procesos de WebView2). */
async function cerrar(proceso: ChildProcess): Promise<void> {
	if (proceso.exitCode !== null || proceso.pid === undefined) return;
	const terminado = new Promise((r) => proceso.once('exit', r));
	try {
		// /T: el árbol entero; /F: sin preguntar. WebView2 no sobrevive a su app, pero así no
		// queda ningún `msedgewebview2.exe` con la carpeta de datos bloqueada para la siguiente.
		execFileSync('taskkill', ['/PID', String(proceso.pid), '/T', '/F'], { stdio: 'ignore' });
	} catch {
		// Ya había terminado.
	}
	await Promise.race([terminado, esperar(10_000)]);
}

async function arrancar(): Promise<{ app: App; proceso: ChildProcess }> {
	if (!existsSync(EJECUTABLE)) {
		throw new Error(
			`No existe ${EJECUTABLE}. Compílalo antes (mira playwright.escritorio.config.ts).`
		);
	}
	const puerto = await puertoLibre();
	const entorno: NodeJS.ProcessEnv = { ...process.env, REVIENTACAJAS_PUERTO_CDP: String(puerto) };
	// Que una variable olvidada en la terminal no cambie los argumentos de WebView2.
	delete entorno.WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS;

	// Desde la raíz del repositorio: el taller llama a `rustup which rustc`, y allí
	// `rust-toolchain.toml` elige la 1.100.0 con `wasm32-wasip1`.
	const proceso = spawn(EJECUTABLE, [], { cwd: RAIZ, env: entorno, stdio: ['ignore', 'pipe', 'pipe'] });
	let texto = '';
	proceso.stdout?.on('data', (d: Buffer) => (texto += d.toString('utf8')));
	proceso.stderr?.on('data', (d: Buffer) => (texto += d.toString('utf8')));

	try {
		// WebView2 tarda un poco en abrir el puerto: se reintenta durante 60 s como mucho.
		let navegador: Browser | undefined;
		for (let intento = 0; !navegador; intento++) {
			if (proceso.exitCode !== null) {
				throw new Error(`La app terminó al arrancar (código ${proceso.exitCode}):\n${texto}`);
			}
			try {
				navegador = await chromium.connectOverCDP(`http://127.0.0.1:${puerto}`, {
					timeout: 5_000
				});
			} catch (e) {
				if (intento >= 120) throw e;
				await esperar(500);
			}
		}

		const contexto = navegador.contexts()[0];
		if (!contexto) throw new Error('WebView2 no tiene ningún contexto');
		const pagina = contexto.pages()[0] ?? (await contexto.waitForEvent('page'));
		await pagina.waitForURL((url) => url.origin === ORIGEN, { timeout: 30_000 });
		return { app: { pagina, navegador, salida: () => texto }, proceso };
	} catch (e) {
		await cerrar(proceso);
		throw e;
	}
}

export const test = base.extend<{ app: App }>({
	app: async ({}, usar, info) => {
		const { app, proceso } = await arrancar();
		const contexto = app.navegador.contexts()[0]!;
		// Trazas de Playwright (pantallas, DOM y red de cada paso) para ver qué pasó si falla.
		await contexto.tracing.start({ screenshots: true, snapshots: true });
		try {
			await usar(app);
		} finally {
			const fallo = info.status !== info.expectedStatus;
			if (fallo) {
				await app.pagina
					.screenshot({ path: info.outputPath('pantalla.png') })
					.catch(() => undefined);
				await info.attach('salida de la app', { body: app.salida(), contentType: 'text/plain' });
			}
			await contexto.tracing
				.stop(fallo ? { path: info.outputPath('traza.zip') } : undefined)
				.catch(() => undefined);
			await cerrar(proceso);
			await app.navegador.close().catch(() => undefined);
		}
	}
});

/**
 * Llama a un comando de Tauri desde la página, como lo haría la interfaz, y devuelve «bien» o el
 * texto del error. Sirve para probar lo que el backend deja hacer y lo que no.
 */
export async function invocar(pagina: Page, comando: string, argumentos: object): Promise<string> {
	return pagina.evaluate(
		async ([comando, argumentos]) => {
			type Internas = { invoke: (c: string, a: object) => Promise<unknown> };
			const tauri = (window as unknown as { __TAURI_INTERNALS__: Internas }).__TAURI_INTERNALS__;
			try {
				await tauri.invoke(comando, argumentos);
				return 'bien';
			} catch (e) {
				return String(e);
			}
		},
		[comando, argumentos] as const
	);
}

export { expect } from '@playwright/test';
