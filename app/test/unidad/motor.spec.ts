// El `Motor` de WASM desde JavaScript, sin navegador: lo que solo puede fallar en la frontera (la
// semilla de 64 bits, guardar y recuperar, cargar el contenido y los errores en español). Las reglas
// se prueban en Rust.
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import {
	initSync,
	Motor,
	type Respuesta,
	type VistaCuerpo
} from '../../src/lib/nucleo/generado/nucleo.js';

const wasm = new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url);
// La mayor semilla posible: no cabe en un número normal de JavaScript, por eso es un `bigint`.
const SEMILLA = 2n ** 64n - 1n;

// Un índice como el que escribe `cargo xtask contenido`, solo con la taquilla del prólogo.
const indice = JSON.stringify({
	version: 1,
	distritos: [
		{ id: '00-estacion-del-norte', parada: 0, nombre: 'Estación del Norte', publicado: true }
	],
	cajas: [
		{
			id: '00-estacion-del-norte/taquilla',
			parada: 0,
			nombre: 'La taquilla de la estación',
			clase: 'Taquilla'
		}
	]
});
const caja = '00-estacion-del-norte/taquilla';

test.beforeAll(() => {
	initSync({ module: readFileSync(wasm) });
});

test('la taquilla se juega, se guarda y se recupera igual', () => {
	const motor = new Motor(indice, undefined, SEMILLA);
	motor.despachar({ tipo: 'EmpezarCaja', parada: 0, caja }, 600);
	const { eventos, guardar } = motor.despachar(
		{ tipo: 'ProbarCombinacion', caja, combinacion: '1 2 3' },
		600
	);
	expect(guardar).toBe(true);
	expect(eventos[0]).toMatchObject({
		tipo: 'CombinacionProbada',
		intento: { cifras: [1, 2, 3] },
		quedan: 5
	});

	const recuperado = new Motor(indice, motor.exportar(), 0n);
	expect(recuperado.vista()).toEqual(motor.vista());
	expect(recuperado.exportar()).toBe(motor.exportar());
});

// Las respuestas cruzan la frontera como objetos con `tipo`, y los índices son los de la vista.
test('se responde con lo que ofrece la vista, y lo que no encaja se dice en español', () => {
	const motor = new Motor(undefined, undefined, SEMILLA);
	const [ejemplo] = motor.vista().cajas;
	const { vista } = motor.despachar(
		{ tipo: 'EmpezarCaja', parada: ejemplo!.parada, caja: ejemplo!.id },
		600
	);
	const cerradura = vista.en_juego?.cerradura;
	const reto = cerradura?.tipo === 'Ruedas' ? cerradura.reto : undefined;
	expect(reto?.cuerpo).toMatchObject({ tipo: 'Compila', pide_linea: false });
	const { motivos } = reto!.cuerpo as Extract<VistaCuerpo, { tipo: 'Compila' }>;

	const responder = (respuesta: Respuesta) =>
		motor.despachar({ tipo: 'Responder', reto: reto!.id, respuesta, tiempo_ms: 0 }, 600);
	const antes = motor.exportar();
	expect(() => responder({ tipo: 'NoCompila', motivo: 9, linea: undefined })).toThrow(/respuesta/);
	expect(() => responder({ tipo: 'Huecos', valores: ['mut'] })).toThrow(/respuesta/);
	expect(motor.exportar()).toBe(antes);

	const motivo = motivos.findIndex((m) => m.startsWith('Hay dos pases de obra'));
	const { eventos } = responder({ tipo: 'NoCompila', motivo, linea: undefined });
	expect(eventos[0]).toMatchObject({
		tipo: 'ExplicacionLista',
		explicacion: { veredicto: 'Abierta', soluciones: [{ respuesta: { motivo } }] }
	});
});

test('una partida de una versión más nueva no se abre, y lo dice', () => {
	expect(() => new Motor(indice, '{"version":99}', 0n)).toThrow(
		'Esta partida es de una versión más nueva del juego. Actualiza el juego para abrirla.'
	);
});

// Lo que escribe `cargo xtask wasm` (y `cargo xtask contenido`) lo entiende el WASM.
test('el contenido del juego se carga distrito a distrito', () => {
	const contenido = new URL('../../static/contenido/', import.meta.url);
	const texto = (ruta: string) => readFileSync(new URL(ruta, contenido), 'utf8');
	const real = texto('indice.json');
	const motor = new Motor(real, undefined, SEMILLA);
	expect(motor.guiones()).toEqual([]);
	expect(() => motor.guion('G05-mover-string', 480)).toThrow(
		'no está cargado el guion «G05-mover-string»'
	);

	const { distritos } = JSON.parse(real) as { distritos: { archivos?: { ruta: string }[] }[] };
	for (const { ruta } of distritos.flatMap((d) => d.archivos ?? [])) {
		motor.cargar_distrito(texto(ruta));
	}
	expect(motor.guiones()).toEqual(['G05-mover-string', 'G06-dos-pases-de-obra']);
	expect(motor.guion('G05-mover-string', 320).id).toBe('G05-mover-string');
});

test('un contenido estropeado o de otra versión se dice en español', () => {
	expect(() => new Motor('{', undefined, 0n)).toThrow(/contenido/);
	const futuro = JSON.stringify({ version: 99, distritos: [], cajas: [] });
	expect(() => new Motor(futuro, undefined, 0n)).toThrow(/versión/);
});
