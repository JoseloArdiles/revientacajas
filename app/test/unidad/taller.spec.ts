// La frontera con la app de escritorio, sin abrirla: que la interfaz llame a comandos que existen, con
// los argumentos que esperan, y que entienda lo que contestan.
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import type { Accion, Motor } from '../../src/lib/nucleo/motor.ts';
import { conElTaller } from '../../src/lib/nucleo/responder.ts';
import { prepararTaller } from '../../src/lib/taller.ts';

const leer = (ruta: string) => readFileSync(new URL(`../../../${ruta}`, import.meta.url), 'utf8');

/** `parar_taller` -> `pararTaller`: Tauri recibe los argumentos con mayúsculas en medio. */
const enCamello = (nombre: string) => nombre.replace(/_(\w)/g, (_, letra) => letra.toUpperCase());

/** Los comandos de Rust, con los argumentos que manda la interfaz. */
function comandosDeRust(): Map<string, string[]> {
	const archivos = ['comandos_taller', 'comandos_partidas', 'datos_uso', 'actualizaciones', 'main'];
	const codigo = archivos.map((a) => leer(`escritorio/src/${a}.rs`)).join('\n');
	const comandos = codigo.matchAll(
		/#\[tauri::command\]\s*(?:pub )?(?:async )?fn (\w+)\(([^)]*)\)/g
	);
	// Lo que pone Tauri, no la interfaz.
	const deTauri = /State<|ElTaller<|ElAlmacen<|AppHandle|WebviewWindow/;
	return new Map(
		[...comandos].map(([, nombre, argumentos]) => [
			nombre!,
			argumentos!
				.split(/,(?![^<]*>)/)
				.filter((a) => a.includes(':') && !deTauri.test(a))
				.map((a) => enCamello(a.split(':')[0]!.trim()))
				.sort()
		])
	);
}

test('cada comando que pide la interfaz existe en Rust, con los mismos argumentos', () => {
	const deRust = comandosDeRust();
	const web = ['taller.ts', 'plataforma.ts', 'partidas/escritorio.ts', 'actualizaciones.ts'];
	const codigo = web.map((a) => leer(`app/src/lib/${a}`)).join('\n');
	const pedidos = [...codigo.matchAll(/llamar(?:<[^(]*>)?\(\s*'(\w+)'(?:,\s*\{([^}]*)\})?/g)];
	expect(pedidos.length).toBeGreaterThan(30);
	for (const [, nombre, argumentos = ''] of pedidos) {
		const claves = argumentos.split(',').flatMap((a) => a.split(':')[0]!.trim() || []);
		expect(claves.sort(), nombre).toEqual(deRust.get(nombre!));
	}
});

/** Pone una app de escritorio de mentira mientras dura `trabajo`. */
async function conEscritorio<T>(
	comandos: Record<string, (argumentos: never) => unknown>,
	trabajo: () => Promise<T>
): Promise<T> {
	let avisar: (mensaje: unknown) => void = () => {};
	const invoke = async (nombre: string, argumentos: never) => {
		const contestar = comandos[nombre];
		if (!contestar) return Promise.reject(`No hay ningún comando ${nombre}`);
		return contestar(argumentos);
	};
	const transformCallback = (llamada: typeof avisar) => ((avisar = llamada), 1);
	const mundo = globalThis as { window?: unknown };
	mundo.window = {
		__TAURI_INTERNALS__: { invoke, transformCallback },
		avisar: (mensaje: unknown) => avisar(mensaje)
	};
	try {
		return await trabajo();
	} finally {
		delete mundo.window;
	}
}

test.describe('las respuestas que el juego no conocía', () => {
	const accion: Extract<Accion, { tipo: 'Responder' }> = {
		tipo: 'Responder',
		reto: 'R01.01',
		respuesta: { tipo: 'Huecos', valores: ['x'] },
		tiempo_ms: 900
	};
	const programa = { reto: 'R01.01', archivos: [], salida: { texto: '3\n', panico: false } };
	const motor = (porProbar: unknown) => ({ para_el_taller: () => porProbar }) as unknown as Motor;
	const listo = () => ({ tipo: 'Listo' });

	test('en la web se quedan como están', async () => {
		expect(await conElTaller(motor(programa), accion)).toBe(accion);
	});

	test('en el escritorio las prueba el compilador', async () => {
		const pedidos: unknown[] = [];
		const probar_respuesta = ({ respuesta }: { respuesta: unknown }) => {
			pedidos.push(respuesta);
			return { vale: false };
		};
		const probar = (m: Motor) =>
			conEscritorio({ estado_taller: listo, probar_respuesta }, () => conElTaller(m, accion));
		expect(await probar(motor(programa))).toEqual({ ...accion, compilada: false });
		expect(pedidos).toEqual([programa]);
		// Si el núcleo ya sabe corregirla, no se compila nada.
		expect(await probar(motor(undefined))).toBe(accion);
		expect(pedidos).toHaveLength(1);
	});

	test('sin Rust, como en la web', async () => {
		const comandos = { estado_taller: () => ({ tipo: 'SinRust' }) };
		expect(await conEscritorio(comandos, () => conElTaller(motor(programa), accion))).toBe(accion);
	});
});

test('un comando que falla da un error con su mensaje', async () => {
	const preparar_taller = () => Promise.reject('Tu Rust es anterior a la 1.85.');
	await conEscritorio({ preparar_taller }, async () => {
		await expect(prepararTaller()).rejects.toThrow('Tu Rust es anterior a la 1.85.');
	});
});
