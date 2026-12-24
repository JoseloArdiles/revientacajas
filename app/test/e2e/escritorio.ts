// Una app de escritorio de mentira para las pruebas del navegador: contesta a los comandos de Tauri desde la
// propia prueba. La de verdad se prueba en `test/escritorio/`.
import { readFileSync } from 'node:fs';
import type { Page } from '@playwright/test';
import { importar_partida, initSync, Motor } from '../../src/lib/nucleo/generado/nucleo.js';
import type { Archivo, EstadoTaller } from '../../src/lib/nucleo/generado/taller.d.ts';

type Contestar = (argumentos: never) => unknown;

const LISTO: EstadoTaller = {
	tipo: 'Listo',
	rustc: { ruta: 'C:/rustc.exe', rustup: 'C:/', version: 'rustc 1.100.0 (4b1a6d5e2 2026-11-05)' }
};

/** Lo que contesta un comando que además va contando algo por su canal. */
export class ConAvisos {
	readonly avisos: unknown[];
	readonly valor: unknown;
	constructor(avisos: unknown[], valor: unknown) {
		this.avisos = avisos;
		this.valor = valor;
	}
}

export class Escritorio {
	estado: EstadoTaller = LISTO;
	/** El código guardado de cada trabajo. */
	readonly trabajos = new Map<string, Archivo[]>();
	/** Los comandos que se han pedido, con sus argumentos. */
	readonly pedidos: { comando: string; argumentos: Record<string, unknown> }[] = [];
	private readonly comandos: Record<string, Contestar>;

	private constructor(partida: string | undefined, comandos: Record<string, Contestar>) {
		let guardada: { id: string; texto: string; resumen: unknown } | undefined;
		if (partida) {
			initSync({
				module: readFileSync(new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url))
			});
			const { partida: texto, resumen } = importar_partida(partida, 5n);
			const motor = new Motor(undefined, texto, 0n);
			guardada = { id: motor.id, texto, resumen };
			motor.free();
		}
		this.comandos = {
			nucleo_listo: () => null,
			lista_de_partidas: () =>
				guardada ? [{ id: guardada.id, resumen: guardada.resumen, problema: null, guardada: 1 }] : [],
			cargar_partida: () => guardada?.texto,
			guardar_partida: (a: { partida: string }) => {
				if (guardada) guardada.texto = a.partida;
				return null;
			},
			estado_taller: () => this.estado,
			parar_taller: () => null,
			leer_trabajo: ({ trabajo }: { trabajo: string }) => this.trabajos.get(trabajo) ?? null,
			guardar_trabajo: (a: { trabajo: string; archivos: Archivo[] }) => {
				this.trabajos.set(a.trabajo, a.archivos);
				return null;
			},
			olvidar_trabajo: ({ trabajo }: { trabajo: string }) => {
				this.trabajos.delete(trabajo);
				return null;
			},
			abrir_en_editor: (a: { trabajo: string; archivos: Archivo[] }) => {
				this.trabajos.set(a.trabajo, a.archivos);
				return 'visual_studio_code';
			},
			comprobar_codigo: () => ({
				parado: false,
				error: null,
				rechazo: null,
				compila: true,
				diagnosticos: [],
				firmas: [],
				nota: null,
				ms: 90
			}),
			...comandos
		};
	}

	/** Lo que se ha pedido de un comando, en orden. */
	de = (comando: string) => this.pedidos.filter((p) => p.comando === comando).map((p) => p.argumentos);

	/** Pone la app de mentira en la página, antes de abrirla. `partida`: la que ya hay guardada. */
	static async en(
		page: Page,
		comandos: Record<string, Contestar> = {},
		partida?: string
	): Promise<Escritorio> {
		const app = new Escritorio(partida, comandos);
		await page.exposeFunction('contestarComando', async (comando: string, argumentos: never) => {
			app.pedidos.push({ comando, argumentos });
			const contestar = app.comandos[comando];
			if (!contestar) {
				// Los del sistema (la ventana, los enlaces) no hacen falta aquí.
				return comando.startsWith('plugin:') ? { valor: 1 } : { fallo: `No hay ningún comando ${comando}` };
			}
			try {
				const dicho = await contestar(argumentos);
				return dicho instanceof ConAvisos ? { avisos: dicho.avisos, valor: dicho.valor } : { valor: dicho };
			} catch (e) {
				return { fallo: e instanceof Error ? e.message : String(e) };
			}
		});
		await page.addInitScript(() => {
			interface Dicho {
				valor?: unknown;
				avisos?: unknown[];
				fallo?: string;
			}
			const mundo = window as unknown as {
				contestarComando: (comando: string, argumentos: unknown) => Promise<Dicho>;
				__TAURI_INTERNALS__: unknown;
			};
			const llamadas: ((mensaje: unknown) => void)[] = [];
			mundo.__TAURI_INTERNALS__ = {
				metadata: {
					currentWindow: { label: 'main' },
					currentWebview: { label: 'main', windowLabel: 'main' }
				},
				transformCallback: (llamada: (mensaje: unknown) => void) => llamadas.push(llamada) - 1,
				unregisterCallback: () => {},
				async invoke(comando: string, argumentos: unknown = {}) {
					// Un canal viaja como «__CHANNEL__:3».
					const texto = JSON.stringify(argumentos);
					const { valor, avisos = [], fallo } = await mundo.contestarComando(comando, JSON.parse(texto));
					const canal = /__CHANNEL__:(\d+)/.exec(texto)?.[1];
					for (const [index, message] of avisos.entries()) llamadas[Number(canal)]?.({ index, message });
					if (fallo !== undefined) throw fallo;
					return valor;
				}
			};
		});
		return app;
	}
}
