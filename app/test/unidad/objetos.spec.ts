// Cómo se dibujan los accesorios de Ferro, las portadas del Cuaderno y las anillas del llavero, contra los que hay en
// el contenido.
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { ACCESORIOS } from '../../src/lib/coleccion/accesorios.ts';
import { ANILLA_DE_SERIE, ANILLAS } from '../../src/lib/coleccion/anillas.ts';
import { PORTADA_DE_SERIE, PORTADAS } from '../../src/lib/coleccion/portadas.ts';

const cosmeticos = readFileSync(new URL('../../../contenido/cosmeticos.toml', import.meta.url), 'utf8');
const deLaCategoria = (cual: string) =>
	cosmeticos
		.split('[[cosmetico]]')
		.filter((c) => c.includes(`categoria = "${cual}"`))
		.map((c) => ({ id: /^id = "(\w+)"$/m.exec(c)![1]!, deSerie: c.includes('de_serie = true') }));

for (const [categoria, dibujos, deSerie] of [
	['ferro', ACCESORIOS, undefined],
	['portada', PORTADAS, PORTADA_DE_SERIE],
	['anilla', ANILLAS, ANILLA_DE_SERIE]
] as const) {
	test(`cada pieza de «${categoria}» tiene su dibujo, y no sobra ninguno`, () => {
		const piezas = deLaCategoria(categoria);
		expect(Object.keys(dibujos).sort()).toEqual(piezas.map((p) => p.id).sort());
		expect(piezas.find((p) => p.deSerie)?.id).toBe(deSerie);
	});
}

test('cada una lleva su propio dibujo', () => {
	const distintos = (dibujos: string[]) => {
		for (const dibujo of dibujos) expect(dibujo).toContain('<');
		expect(new Set(dibujos).size).toBe(dibujos.length);
	};
	distintos(Object.values(ACCESORIOS).map((a) => a.dibujo));
	distintos(Object.values(PORTADAS).map((p) => p.dibujo));
	distintos(Object.values(ANILLAS).map((a) => a.dibujo('url(#metal)')));
});
