// El accesorio («fixture») `app`: arranca la app de escritorio real y conecta Playwright con su
// ventana por el protocolo de DevTools (CDP) de WebView2 (spike S9).
//
// ¿Por qué CDP y no `tauri-driver`? `tauri-driver` habla WebDriver y en Windows necesita
// `msedgedriver.exe` de la MISMA versión que el WebView2 instalado, que se actualiza solo: en la
// CI se rompería cada pocas semanas. CDP viene dentro de WebView2 (es Chromium), Playwright ya está
// en el proyecto y el S4 ya lo usó así (`scripts/probar-webview2.mjs`).
//
// Cada prueba arranca su propia app, con una carpeta de datos vacía, y la cierra al acabar: así
// «arranca» es un arranque de verdad, ninguna prueba hereda lo que dejó la anterior y ninguna toca las
// partidas de quien usa el equipo.

import { type ChildProcess, execFileSync, spawn } from 'node:child_process';
import { existsSync, mkdtempSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import { createServer, type AddressInfo } from 'node:net';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { test as base, chromium, type Browser, type Page } from '@playwright/test';

/** La raíz del repositorio. */
export const RAIZ = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');

/** El ejecutable compilado con `--features depuracion-remota` (o el que diga la variable). */
export const EJECUTABLE =
	process.env.REVIENTACAJAS_EXE ?? path.join(RAIZ, 'target', 'release', 'Revientacajas.exe');

/** El origen desde el que WebView2 sirve la app empotrada en el ejecutable (Windows). */
export const ORIGEN = 'http://tauri.localhost';

export type App = {
	pagina: Page;
	navegador: Browser;
	proceso: ChildProcess;
	/** Dónde lo guarda todo. */
	carpeta: string;
	/** Lo que la app ha escrito hasta ahora por su salida estándar y de errores. */
	salida: () => string;
	/** La cierra como quien pulsa la X y espera a que termine sola. */
	cerrarConLaX: () => Promise<void>;
	/** La mata de golpe, como un corte de luz (si sigue abierta), y la abre otra vez con los mismos datos. */
	reabrir: () => Promise<void>;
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

/** Una orden de PowerShell; devuelve lo que escribe. */
export const powershell = (orden: string) =>
	execFileSync('powershell', ['-NoProfile', '-Command', orden], { encoding: 'utf8' }).trim();

/**
 * Ejecuta una orden de PowerShell sobre la ventana del juego, `$v`, con las funciones de Windows que hay
 * en `[W.U]`. No vale la «ventana principal» que da PowerShell: con la del juego minimizada, es otra que
 * está escondida (la que avisa a la app de que la han abierto dos veces).
 */
export const conLaVentana = ({ pid }: ChildProcess, orden: string) =>
	powershell(
		`Add-Type -Namespace W -Name U -MemberDefinition '
			[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr madre, IntPtr tras, string clase, string titulo);
			[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr v, out uint proceso);
			[DllImport("user32.dll")] public static extern bool PostMessage(IntPtr v, uint mensaje, IntPtr a, IntPtr b);
			[DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr v, int x, int y, int ancho, int alto, bool pintar);
			[DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr v, int como);
			[DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr v);
		'
		$v = [IntPtr]::Zero
		do {
			$v = [W.U]::FindWindowEx(0, $v, [NullString]::Value, 'Revientacajas')
			if ($v -eq 0) { throw 'La app no tiene ventana' }
			$de = 0
			[void][W.U]::GetWindowThreadProcessId($v, [ref]$de)
		} until ($de -eq ${pid})
		${orden}`
	);

type Abierta = Pick<App, 'pagina' | 'navegador' | 'proceso' | 'salida'>;
type Entorno = Record<string, string>;

async function arrancar(carpeta: string, deLaPrueba: Entorno): Promise<Abierta> {
	if (!existsSync(EJECUTABLE)) {
		throw new Error(
			`No existe ${EJECUTABLE}. Compílalo antes (mira playwright.escritorio.config.ts).`
		);
	}
	const puerto = await puertoLibre();
	const entorno: NodeJS.ProcessEnv = {
		...process.env,
		REVIENTACAJAS_PUERTO_CDP: String(puerto),
		REVIENTACAJAS_DATOS: carpeta,
		...deLaPrueba
	};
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
				throw new Error(
					`La app terminó al arrancar (código ${proceso.exitCode}). ¿Es la app? El juego de terminal ` +
						`se compila con el mismo nombre en la misma carpeta.\n${texto}`
				);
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
		// Trazas de Playwright (pantallas, DOM y red de cada paso) para ver qué pasó si falla.
		await contexto.tracing.start({ screenshots: true, snapshots: true });
		return { pagina, navegador, salida: () => texto, proceso };
	} catch (e) {
		await cerrar(proceso);
		throw e;
	}
}

export const test = base.extend<{ app: App; entorno: Entorno }>({
	/** Más variables de entorno para la app, si la prueba las necesita. */
	entorno: async ({}, usar) => usar({}),
	app: async ({ entorno }, usar, info) => {
		const carpeta = mkdtempSync(path.join(tmpdir(), 'revientacajas-'));
		let abierta = await arrancar(carpeta, entorno);
		const app: App = {
			...abierta,
			carpeta,
			async cerrarConLaX() {
				const { proceso } = abierta;
				const terminado = new Promise<boolean>((r) => proceso.once('exit', () => r(true)));
				const WM_CLOSE = '0x10';
				conLaVentana(proceso, `[W.U]::PostMessage($v, ${WM_CLOSE}, 0, 0)`);
				const sola = await Promise.race([terminado, esperar(10_000).then(() => false)]);
				if (!sola) throw new Error(`La app no se ha cerrado en 10 s:\n${abierta.salida()}`);
			},
			async reabrir() {
				await cerrar(abierta.proceso);
				await abierta.navegador.close().catch(() => undefined);
				abierta = await arrancar(carpeta, entorno);
				Object.assign(app, abierta);
			}
		};
		try {
			await usar(app);
		} finally {
			const contexto = app.navegador.contexts()[0];
			const fallo = info.status !== info.expectedStatus;
			if (fallo) {
				await app.pagina
					.screenshot({ path: info.outputPath('pantalla.png') })
					.catch(() => undefined);
				await info.attach('salida de la app', { body: app.salida(), contentType: 'text/plain' });
			}
			await contexto?.tracing
				.stop(fallo ? { path: info.outputPath('traza.zip') } : undefined)
				.catch(() => undefined);
			await cerrar(abierta.proceso);
			await app.navegador.close().catch(() => undefined);
			// WebView2 tarda un momento en soltar sus archivos. Si no los suelta, ahí se queda: es la
			// carpeta temporal.
			await rm(carpeta, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 }).catch(
				() => undefined
			);
		}
	}
});

/** Llama a un comando de Tauri desde la página, como lo haría la interfaz, y devuelve lo que contesta. */
export async function pedir<T>(pagina: Page, comando: string, argumentos: object = {}): Promise<T> {
	return pagina.evaluate(
		async ([comando, argumentos]) => {
			type Internas = { invoke: (c: string, a: object) => Promise<unknown> };
			const tauri = (window as unknown as { __TAURI_INTERNALS__: Internas }).__TAURI_INTERNALS__;
			try {
				return (await tauri.invoke(comando, argumentos)) as T;
			} catch (e) {
				// Tauri rechaza con el texto suelto del error.
				throw e instanceof Error ? e : new Error(String(e));
			}
		},
		[comando, argumentos] as const
	) as Promise<T>;
}

/**
 * Lo mismo, pero devuelve «bien» o el texto del error. Sirve para probar lo que el backend deja hacer y
 * lo que no.
 */
export const invocar = (pagina: Page, comando: string, argumentos: object): Promise<string> =>
	pedir(pagina, comando, argumentos).then(
		() => 'bien',
		(e: Error) => e.message
	);

export { expect } from '@playwright/test';
