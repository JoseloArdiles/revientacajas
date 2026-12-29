// Los dibujos de las insignias (`lib/expediente/emblemas.ts`, plan 5.6.4), contra las que hay en el contenido.
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { EMBLEMAS } from '../../src/lib/expediente/emblemas.ts';

const logros = readFileSync(new URL('../../../contenido/logros.toml', import.meta.url), 'utf8');
const ids = [...logros.matchAll(/^id = "(\w+)"$/gm)].map(([, id]) => id!);
const dibujos = Object.entries(EMBLEMAS).map(([id, dibujo]) => ({ id, dibujo: dibujo! }));

test('cada dibujo es de una insignia que existe, y ninguna se queda sin el suyo', () => {
	expect(ids.length).toBeGreaterThan(100);
	expect(Object.keys(EMBLEMAS).sort()).toEqual([...ids].sort());
	// Dos iguales no se distinguirían en el estuche.
	expect(new Set(dibujos.map((d) => d.dibujo)).size).toBe(dibujos.length);
});

test('un dibujo pesa menos de 3 KB, no lleva texto ni pone colores por su cuenta', () => {
	for (const { id, dibujo } of dibujos) {
		expect(dibujo.length, id).toBeLessThan(3 * 1024);
		expect(dibujo, id).not.toMatch(/<text|fill=|stroke=|style=|NaN|undefined/);
		// Solo las letras que `Insignia.svelte` sabe pintar.
		const letras = [...dibujo.matchAll(/class="([^"]*)"/g)].flatMap(([, c]) => c!.split(' '));
		expect(letras.filter((l) => !/^[bclfgmxyrd]$/.test(l)), id).toEqual([]);
	}
});
