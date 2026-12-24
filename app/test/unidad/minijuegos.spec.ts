// Cómo cambia una jugada al mover una pieza (`lib/visual/juegos/jugada.ts`). Si está bien o mal lo decide Rust, y sus
// pruebas están en `crates/memoria`.
import { expect, test } from '@playwright/test';
import { alLado, colocar, elMasCercano, enFila, sitiosDe } from '../../src/lib/visual/juegos/jugada.ts';
import type { PiezaDeJuego } from '../../src/lib/nucleo/laminas.ts';

const pieza = (puesta: number | null, sitios: number[]): PiezaDeJuego =>
	({ nombre: 'x', clase: 'puerta', largo: 1, puesta, sitios, donde: '', mal: false }) as unknown as PiezaDeJuego;

test('cada pieza va a su sitio sin mover las demás', () => {
	expect(colocar('furgon', [null, 0, null], 2, 1)).toEqual([null, 0, 1]);
	expect(colocar('reparto', [1, 3], 1, null)).toEqual([1, null]);
	expect(colocar('guardia', [2, 5], 0, 4)).toEqual([4, 5]);
});

test('las puertas van siempre seguidas', () => {
	// Están puestas la 2 y la 0, en ese orden.
	const jugada = [2, null, 1, null];
	expect(enFila(jugada)).toEqual([2, 0]);
	expect(colocar('puertas', jugada, 1, 2)).toEqual([3, 2, 1, null]);
	expect(colocar('puertas', jugada, 1, 3)).toEqual([2, 3, 1, null]);
	expect(colocar('puertas', jugada, 2, null)).toEqual([1, null, null, null]);
	// Cambiar de orden dos que ya están.
	expect(colocar('puertas', jugada, 0, 1)).toEqual([1, null, 2, null]);
});

test('una puerta no puede dejar un puesto vacío por encima', () => {
	const todos = [1, 2, 3];
	const piezas = [pieza(1, todos), pieza(null, todos), pieza(null, todos)];
	expect(sitiosDe('puertas', piezas, 1)).toEqual([1, 2]);
	expect(sitiosDe('puertas', piezas, 0)).toEqual([1]);
	expect(sitiosDe('reparto', piezas, 1)).toEqual(todos);
});

test('las flechas van de sitio en sitio y paran en el borde', () => {
	const sitios = [2, 3, 5];
	expect(alLado('reparto', sitios, null, 1)).toBe(2);
	expect(alLado('reparto', sitios, null, -1)).toBe(5);
	expect(alLado('reparto', sitios, 3, 1)).toBe(5);
	expect(alLado('reparto', sitios, 5, 1)).toBeUndefined();
	expect(alLado('reparto', sitios, 2, -1)).toBeUndefined();
	// En el furgón, cada flecha lleva a su lado.
	expect(alLado('furgon', [0, 1], null, -1)).toBe(0);
	expect(alLado('furgon', [0, 1], null, 1)).toBe(1);
});

test('al arrastrar fuera, se queda en el borde', () => {
	expect(elMasCercano([1, 2, 3], 9)).toBe(3);
	expect(elMasCercano([1, 2, 3], -4)).toBe(1);
	expect(elMasCercano([], 2)).toBeUndefined();
});
