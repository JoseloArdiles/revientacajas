// Los cuarenta sellos del golpe del día (`lib/cuaderno/sellos.ts`, plan 3.11.2 y A210).
import { expect, test } from '@playwright/test';
import { SELLOS } from '../../src/lib/cuaderno/sellos.ts';

const numerados = SELLOS.map((sello, i) => ({ ...sello, cual: `sello ${i + 1}, ${sello.nombre}` }));

test('son cuarenta, y no hay dos con el mismo nombre ni el mismo dibujo', () => {
	expect(SELLOS).toHaveLength(40);
	expect(new Set(SELLOS.map((s) => s.nombre)).size).toBe(40);
	expect(new Set(SELLOS.map((s) => s.dibujo)).size).toBe(40);
});

test('todos tienen nombre, para leerlo detrás de «Sello 12 de 40:», y valor facial', () => {
	for (const { nombre, valor, cual } of numerados) {
		expect(nombre, cual).toMatch(/^((el|la|los|las) \S|Ferro, ).*[^.\s]$/);
		expect(Number.isInteger(valor) && valor > 0 && valor < 100, cual).toBe(true);
	}
	// El que pone de ejemplo el plan.
	expect(SELLOS[11]!.nombre).toBe('el tranvía de la Línea 1');
});

test('un dibujo pesa menos de 1,5 KB, no lleva texto ni pone colores por su cuenta', () => {
	for (const { dibujo, cual } of numerados) {
		expect(dibujo.length, cual).toBeGreaterThan(100);
		expect(dibujo.length, cual).toBeLessThanOrEqual(1.5 * 1024);
		expect(dibujo, cual).not.toMatch(/<text|fill=|stroke=|style=|NaN|undefined/);
		// Solo las letras que `SelloDeCorreos.svelte` sabe pintar.
		const letras = [...dibujo.matchAll(/class="([^"]*)"/g)].flatMap(([, c]) => c!.split(' '));
		expect(letras.filter((l) => !/^[mscfglx]$/.test(l)), cual).toEqual([]);
	}
});
