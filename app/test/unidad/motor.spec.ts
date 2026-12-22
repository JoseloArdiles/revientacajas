// El `Motor` de WASM desde JavaScript, sin navegador: lo que solo puede fallar en la frontera (la
// semilla de 64 bits, guardar y recuperar, y los errores en español). Las reglas se prueban en Rust.
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { initSync, Motor } from '../../src/lib/nucleo/generado/nucleo.js';

const wasm = new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url);
// La mayor semilla posible: no cabe en un número normal de JavaScript, por eso es un `bigint`.
const SEMILLA = 2n ** 64n - 1n;

const catalogo = JSON.stringify({
	cajas: [{ id: '00-estacion-del-norte/taquilla', parada: 0, nombre: 'La taquilla de la estación', clase: 'Taquilla' }],
	retos: []
});
const caja = '00-estacion-del-norte/taquilla';

test.beforeAll(() => {
	initSync({ module: readFileSync(wasm) });
});

test('la taquilla se juega, se guarda y se recupera igual', () => {
	const motor = new Motor(catalogo, undefined, SEMILLA);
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

	const recuperado = new Motor(catalogo, motor.exportar(), 0n);
	expect(recuperado.vista()).toEqual(motor.vista());
	expect(recuperado.exportar()).toBe(motor.exportar());
});

test('una partida de una versión más nueva no se abre, y lo dice', () => {
	expect(() => new Motor(catalogo, '{"version":99}', 0n)).toThrow(
		'Esta partida es de una versión más nueva del juego. Actualiza el juego para abrirla.'
	);
});
