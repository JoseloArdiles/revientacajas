// La política en «Lectura fácil»: mismos apartados que el texto completo, y las reglas de frases cortas (4.15.6).
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { PRIVACIDAD_FACIL } from '../../src/lib/datos-uso/privacidad-facil.ts';

const COMPLETA = readFileSync(new URL('../../src/routes/privacidad/+page.svelte', import.meta.url), 'utf8');

test('tiene los mismos apartados que el texto completo, en el mismo orden', () => {
	const suyos = [...COMPLETA.matchAll(/<h2 id="t-([a-z]+)">([^<]+)<\/h2>/g)]
		.map(([, id, titulo]) => ({ id, titulo }))
		.filter(({ id }) => id !== 'resumen');
	expect(PRIVACIDAD_FACIL.map(({ id, titulo }) => ({ id, titulo }))).toEqual(suyos);
});

test('ninguna frase pasa de 20 palabras, y no hay paréntesis ni porcentajes', () => {
	for (const parrafo of PRIVACIDAD_FACIL.flatMap((a) => a.texto)) {
		for (const frase of parrafo.split(/(?<=[.:;?!])\s+/)) {
			const palabras = frase.match(/[\p{L}\d]+/gu)?.length ?? 0;
			expect(palabras, frase).toBeLessThanOrEqual(20);
		}
		expect(parrafo).not.toMatch(/[()%]/);
	}
});

test('los plazos y la edad son los del texto completo', () => {
	const facil = PRIVACIDAD_FACIL.flatMap((a) => a.texto).join(' ');
	for (const cifra of ['180 días', '31 días', '30 días', '14 días', '7 días más', '3 años', '16 años', '10 días hábiles']) {
		expect(COMPLETA.replace(/\s+/g, ' '), cifra).toContain(cifra);
		expect(facil, cifra).toContain(cifra);
	}
});
