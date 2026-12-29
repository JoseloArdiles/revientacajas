// Los ajustes: cómo se leen y se guardan (plan 3.12.13).
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import {
	desdeBloque,
	enBloque,
	JUEGO_POR_DEFECTO,
	POR_DEFECTO
} from '../../src/lib/estado/catalogo.ts';
import { initSync, Motor } from '../../src/lib/nucleo/generado/nucleo.js';
import { cuando } from '../../src/lib/partidas/textos.ts';

test('sin nada guardado, o con algo que no se entiende, valen los de por defecto', () => {
	expect(desdeBloque({})).toEqual(POR_DEFECTO);
	const raro = {
		aspecto: { modo_color: 'fucsia', dia_desde: '03:00' },
		lectura: { tamano: 7 },
		acceso: { atajos: 'no', zonas: '56' }
	};
	expect(desdeBloque(raro)).toEqual(POR_DEFECTO);
	expect(POR_DEFECTO).toMatchObject({ modoColor: 'sistema', tamano: 1, zonas: 44, atajos: true });
});

test('se escribe solo lo que cambia, sin tocar lo demás', () => {
	const antes = { aspecto: { modo_color: 'dia', de_otra_version: 3 }, sonido: { general: 20 } };
	const despues = enBloque(antes, { esmalte: 'gris-acero', atajos: false });
	expect(despues).toEqual({
		aspecto: { modo_color: 'dia', de_otra_version: 3, esmalte: 'gris-acero' },
		sonido: { general: 20 },
		acceso: { atajos: false }
	});
	// El de antes sigue igual: hace falta para deshacer.
	expect(antes.aspecto).toEqual({ modo_color: 'dia', de_otra_version: 3 });
	expect(desdeBloque(despues)).toMatchObject({
		modoColor: 'dia',
		esmalte: 'gris-acero',
		atajos: false
	});
});

test('lo que se escribe se vuelve a leer igual', () => {
	const todos = { ...POR_DEFECTO, tamano: 1.5, zonas: 56, focoVisible: true, apertura: 'corta' } as const;
	expect(desdeBloque(enBloque({}, todos))).toEqual(todos);
});

test('los de juego de por defecto son los que pone el núcleo', () => {
	const wasm = new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url);
	initSync({ module: readFileSync(wasm) });
	const motor = new Motor(JSON.stringify({ version: 1, distritos: [], cajas: [] }), undefined, 1n);
	expect(motor.vista().ajustes).toEqual(JUEGO_POR_DEFECTO);
});

test('cuándo se jugó una partida', () => {
	const ahora = new Date(2026, 11, 23, 9, 0);
	const dice = (...f: [number, number, number, number, number]) =>
		cuando(new Date(...f).getTime(), ahora);
	expect(dice(2026, 11, 23, 0, 5)).toBe('hoy, 0:05');
	expect(dice(2026, 11, 22, 22, 40)).toBe('ayer, 22:40');
	expect(dice(2026, 11, 3, 22, 40)).toBe('3 de diciembre, 22:40');
	expect(dice(2025, 11, 31, 10, 0)).toBe('31 de diciembre de 2025, 10:00');
});
